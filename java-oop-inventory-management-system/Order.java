public class Order implements Comparable<Order>{

   private static int orderCounter = 0;
   private int orderID;
   private Service service;
   private int quantity;
   private double fixedPrice;
   private double fixedShippingFee;
   private String destinationRegion;
   private String destinationCity;
   private String destinationPostCode;

   public Order(Service service, int quantity, String destinationRegion, String destinationCity, String destinationPostCode) {
      this.service = service;
      this.quantity = quantity;
      this.destinationRegion = destinationRegion;
      this.destinationCity = destinationCity;
      this.destinationPostCode = destinationPostCode;
      orderCounter++;
      orderID = orderCounter;
      fixedPrice = service.calculateService();
      fixedShippingFee = service.calculateShippingFee();
   }

   // Getters and setters
   public static int getOrderCounter() {
      return orderCounter;
   }
   public static void setOrderCounter(int orderCounter) {
      Order.orderCounter = orderCounter;
   }
   public int getOrderID() {
      return orderID;
   }
   public void setOrderID(int orderID) {
      this.orderID = orderID;
   }
   public Service getService() {
      return service;
   }
   public void setService(Service service) {
      this.service = service;
   }
   public int getQuantity() {
      return quantity;
   }
   public void setQuantity(int quantity) {
      this.quantity = quantity;
   }
   public double getFixedPrice() {
      return fixedPrice;
   }
   public void setFixedPrice(double fixedPrice) {
      this.fixedPrice = fixedPrice;
   }
   public double getFixedShippingFee() {
      return fixedShippingFee;
   }
   public void setFixedShippingFee(double fixedShippingFee) {
      this.fixedShippingFee = fixedShippingFee;
   }
   public String getDestinationRegion() {
      return destinationRegion;
   }
   public void setDestinationRegion(String destinationRegion) {
      this.destinationRegion = destinationRegion;
   }
   public String getDestinationCity() {
      return destinationCity;
   }
   public void setDestinationCity(String destinationCity) {
      this.destinationCity = destinationCity;
   }
   public String getDestinationPostCode() {
      return destinationPostCode;
   }
   public void setDestinationPostCode(String destinationPostCode) {
      this.destinationPostCode = destinationPostCode;
   }
   
   public double calculateOrderCost(){
      if (service instanceof FoodDelivery) {

         FoodDelivery fd = (FoodDelivery) service;
         return (quantity * fd.getMealPrice()) + fixedShippingFee;

      } else if (service instanceof Streaming) {

         Streaming str = (Streaming) service;
         return (quantity * (str.getCostPerDay() * str.getDays())) + fixedShippingFee;

      } else if (service instanceof Item) {

         Item itm = (Item) service;
         return (quantity * itm.getItemPrice()) + fixedShippingFee;

      }
      return 0;
   }

   @Override
   public int compareTo(Order otherOrder) {
      return Double.compare(otherOrder.calculateOrderCost(), this.calculateOrderCost());
   }
}